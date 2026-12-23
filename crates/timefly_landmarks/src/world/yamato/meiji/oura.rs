//! Oura Cathedral over the harbour of Nagasaki: a little wooden church with three pointed towers,
//! finished for the foreign sailors in 1864, where a few weeks later people from Urakami came in
//! and whispered that they had been Christians in secret for 250 years; and the bigger one of
//! white plaster and brick that it grew into. `+x` runs up the nave, to the south.
use super::super::super::anatolia::arch;
use super::*;

const HALF: Vec2 = Vec2::new(28., 24.);
const PLASTERED: Colour = [226, 222, 208];
const TRIM: Colour = [198, 190, 172];
const PANE: Colour = [70, 86, 112];
const GOLDEN: Colour = [206, 172, 92];
const SLATE: Colour = [94, 98, 104];
const TERRACE: Colour = [184, 174, 154];
/// The floor, up the steps from the street.
const FLOOR: f32 = LOW + 1.8;

pub(super) fn cathedral(s: &mut Site) {
    s.block(TERRACE, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        s.block(GRANITE, [4., 0., 40., 30.], 0., FLOOR);
        for i in 0..6 {
            let x = -17. - 0.6 * i as f32;
            s.block(
                GRANITE,
                [x, 0., 0.7, 9.],
                0.,
                FLOOR - 0.28 * (i as f32 + 1.),
            );
        }
    });
    if s.phase == Some("first") {
        first(s);
    } else {
        second(s);
    }
    s.placed(Vec2::new(-20., 9.), 0., |s| {
        // The French Mary who was sent to mark the day.
        s.post(GRANITE, Vec2::ZERO, &[(0.7, 0.), (0.6, LOW + 1.4)], 8);
        s.standing(PLASTERED, Vec2::ZERO, Vec2::NEG_X, LOW + 1.4, 1.8);
    });
    for i in 0..s.steps(15, 12, 8) {
        let z = if i % 2 == 0 { -20.5 } else { 20.5 };
        palm(s, Vec2::new(-14. + 5.6 * (i / 2) as f32, z), i);
    }
}

/// A sago palm, or a camphor tree at the back.
fn palm(s: &mut Site, p: Vec2, seed: usize) {
    if p.x > 4. {
        return s.tree(p, LOW, 8. + 3. * spread(seed));
    }
    let top = LOW + 3. + 1.6 * spread(seed * 3);
    s.post(TRUNK, p, &[(0.26, LOW), (0.2, top)], 6);
    for i in 0..s.steps(11, 7, 5) {
        let way = radial(i, s.steps(11, 7, 5));
        let (mid, tip) = (
            point(p + way * 1.1, top + 0.8),
            point(p + way * 2.2, top - 0.1),
        );
        s.rod(CEDAR, point(p, top), mid, 0.16);
        s.rod(CEDAR, mid, tip, 0.1);
    }
}

/// A pointed window `wide` across in the wall whose outside is `out`, from `lo` to its point.
fn lancet(s: &mut Site, c: Colour, p: Vec2, out: Vec2, [lo, hi]: [f32; 2], wide: f32) {
    let outline = arch(wide, hi - lo, true, s.steps(5, 3, 2));
    let mut line = vec![Vec2::new(-0.5 * wide, 0.)];
    line.extend(outline);
    line.push(Vec2::new(0.5 * wide, 0.));
    line.dedup_by(|a, b| a.distance(*b) < 0.01);
    if line[0].distance(line[line.len() - 1]) < 0.01 {
        line.pop();
    }
    s.relief(c, point(p, lo), out, &line, 0.1);
}

/// An aisled church: the nave `[x0, x1]` long and `wide`, its walls to `high`, and beside it a
/// lower roof for each of `aisles`, given as the outer half width and the height of its walls.
fn aisled(s: &mut Site, [x0, x1]: [f32; 2], wide: f32, high: f32, aisles: &[[f32; 2]]) {
    let (mid, long) = (0.5 * (x0 + x1), x1 - x0);
    s.block(PLASTERED, [mid, 0., long, wide], FLOOR, high);
    s.with_finish(Finish::RoofTile, |s| {
        s.gable(SLATE, [mid, 0., long + 0.6, wide + 1.2], high, 0.42 * wide);
    });
    let mut inner = 0.5 * wide;
    let mut roof = high - 1.9;
    for &[half, eaves] in aisles {
        s.block(PLASTERED, [mid, 0., long, 2. * half], FLOOR, eaves);
        for side in [-1., 1.] {
            // The lean-to over it.
            let line = [
                Vec2::new(0., 0.),
                Vec2::new(half - inner + 0.5, 0.),
                Vec2::new(0., roof - eaves),
            ];
            let line = line.map(|p| Vec2::new(p.x * side, p.y));
            let at = Vec3::new(mid, eaves, side * inner);
            s.with_finish(Finish::RoofTile, |s| {
                s.pierced(SLATE, at, Vec2::Y, &line, long + 0.4);
            });
            let size = Vec3::new(long, 0.6 * (roof - eaves), half - inner);
            s.m.collide(
                at + Vec3::new(0., 0.3 * (roof - eaves), 0.5 * side * size.z),
                size,
            );
        }
        (inner, roof) = (half, eaves - 0.5);
    }
}

fn first(s: &mut Site) {
    aisled(s, [-9., 14.], 5.4, FLOOR + 7.2, &[[5.4, FLOOR + 4.6]]);
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for i in 0..s.steps(6, 6, 0) {
            let x = -6. + 3.7 * i as f32;
            lancet(
                s,
                PANE,
                Vec2::new(x, side * 5.4),
                out,
                [FLOOR + 1.2, FLOOR + 4.],
                1.,
            );
        }
        tower(
            s,
            Vec2::new(-10., side * 4.6),
            1.5,
            [FLOOR + 7.4, FLOOR + 13.4],
        );
    }
    tower(s, Vec2::new(-10.4, 0.), 2., [FLOOR + 10.6, FLOOR + 19.6]);
    let front = Vec2::new(-10.3, 0.);
    s.block(PLASTERED, [-9.6, 0., 1.2, 11.], FLOOR, FLOOR + 7.);
    s.block(TRIM, [-9.7, 0., 1.4, 11.4], FLOOR + 6.7, FLOOR + 7.1);
    lancet(
        s,
        WOOD,
        front - Vec2::X * 2.1,
        Vec2::NEG_X,
        [FLOOR, FLOOR + 3.6],
        1.7,
    );
    for side in [-1., 1.] {
        let p = Vec2::new(-11.55, side * 4.6);
        lancet(s, WOOD, p, Vec2::NEG_X, [FLOOR, FLOOR + 3.], 1.3);
    }
}

/// An eight-sided tower `r` across its corners up to `body`, and its spire to `tip` with a cross.
fn tower(s: &mut Site, p: Vec2, r: f32, [body, tip]: [f32; 2]) {
    s.post(PLASTERED, p, &[(r, FLOOR), (r, body)], 8);
    s.post(TRIM, p, &[(1.12 * r, body - 0.3), (1.12 * r, body)], 8);
    s.post(SLATE, p, &[(1.08 * r, body), (0.12, tip)], 8);
    cross(s, point(p, tip), 1.3);
    if s.near() {
        for i in 0..8 {
            let [a, b] = [i, i + 1].map(|i| p + radial(i, 8) * r);
            s.openings_in(PANE, [a, b], 1, 0.45 * r, [body - 2.6, body - 0.8]);
        }
    }
}

fn cross(s: &mut Site, at: Vec3, h: f32) {
    s.beam(GOLDEN, at - Vec3::Y * 0.2, at + Vec3::Y * h, 0.07);
    let arm = at + Vec3::Y * 0.68 * h;
    s.beam(
        GOLDEN,
        arm - Vec3::Z * 0.3 * h,
        arm + Vec3::Z * 0.3 * h,
        0.07,
    );
}

fn second(s: &mut Site) {
    aisled(
        s,
        [-11., 17.],
        6.4,
        FLOOR + 10.6,
        &[[6.2, FLOOR + 7.4], [9.4, FLOOR + 4.8]],
    );
    // The choir's end, and the rooms beside it.
    s.post(
        PLASTERED,
        Vec2::new(17., 0.),
        &[(3.2, FLOOR), (3.2, FLOOR + 9.4)],
        8,
    );
    s.post(
        SLATE,
        Vec2::new(17., 0.),
        &[(3.5, FLOOR + 9.4), (0., FLOOR + 12.)],
        8,
    );
    for side in [-1., 1.] {
        s.block(PLASTERED, [13., side * 10., 7., 6.], FLOOR, FLOOR + 4.8);
        s.tiled_flat([13., side * 10., 7.6, 6.6], FLOOR + 4.8);
    }
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for i in 0..s.steps(6, 6, 0) {
            let x = -8.6 + 3.5 * i as f32;
            lancet(
                s,
                PANE,
                Vec2::new(x, side * 9.4),
                out,
                [FLOOR + 1.2, FLOOR + 4.2],
                1.2,
            );
            lancet(
                s,
                PANE,
                Vec2::new(x, side * 6.2),
                out,
                [FLOOR + 5.4, FLOOR + 7.1],
                0.9,
            );
            s.block(PLASTERED, [x + 1.75, side * 9.7, 0.6, 1.], 0., FLOOR + 4.2);
        }
    }
    front(s);
}

impl Site<'_> {
    fn tiled_flat(&mut self, at: [f32; 4], y: f32) {
        self.with_finish(Finish::RoofTile, |s| s.ridged(SLATE, at, y, 1.7));
    }
}

/// The west front, which here looks north: a gable with a porch and one tall spire in the middle.
fn front(s: &mut Site) {
    let gable = [
        [-9.8, 0.],
        [9.8, 0.],
        [9.8, 5.6],
        [6.6, 6.6],
        [6.6, 8.6],
        [3.4, 10.4],
        [3.4, 12.],
        [0., 14.6],
        [-3.4, 12.],
        [-3.4, 10.4],
        [-6.6, 8.6],
        [-6.6, 6.6],
        [-9.8, 5.6],
    ];
    let line = gable.map(Vec2::from);
    s.crest(
        PLASTERED,
        Vec3::new(-11.4, FLOOR, 0.),
        Vec2::NEG_X,
        &line,
        0.9,
    );
    for (half, high) in [(9.8, 5.6), (6.6, 8.6), (3.4, 12.)] {
        let at = Vec3::new(-11.4, FLOOR + 0.5 * high, 0.);
        s.m.collide(at, Vec3::new(0.9, high, 2. * half));
    }
    // The tower stands half in the wall, over the door.
    s.block(PLASTERED, [-12.4, 0., 3.2, 4.4], FLOOR, FLOOR + 12.);
    s.block(TRIM, [-12.4, 0., 3.5, 4.7], FLOOR + 11.7, FLOOR + 12.1);
    tower(s, Vec2::new(-12.3, 0.), 1.7, [FLOOR + 16., FLOOR + 25.4]);
    let north = Vec2::NEG_X;
    let mut window = |z: f32, x: f32, y: [f32; 2], wide: f32, c: Colour| {
        lancet(
            s,
            TRIM,
            Vec2::new(x, z),
            north,
            [y[0] - 0.15, y[1] + 0.3],
            wide + 0.6,
        );
        lancet(s, c, Vec2::new(x - 0.12, z), north, y, wide);
    };
    window(0., -14.05, [FLOOR, FLOOR + 4.2], 2., WOOD);
    window(0., -14.05, [FLOOR + 6., FLOOR + 10.4], 2., PANE);
    for side in [-1., 1.] {
        window(side * 5., -11.9, [FLOOR, FLOOR + 3.4], 1.5, WOOD);
        window(side * 5., -11.9, [FLOOR + 4.4, FLOOR + 7.4], 1.3, PANE);
        window(side * 8.2, -11.9, [FLOOR + 1.4, FLOOR + 4.4], 1.1, PANE);
    }
}
