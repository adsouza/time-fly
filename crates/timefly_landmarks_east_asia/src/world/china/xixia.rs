//! Tomb 3 of the Western Xia, under the Helan mountains: walls, gates, and a tower of seven
//! roofs that was never hollow. The rain has had its roofs. `+z` is the way in, from the
//! south-east; `+x` runs north-east.
use super::*;

const GRAVELLY: Colour = [160, 148, 122];
const LOESS: Colour = [196, 164, 112];
const RED_WALL: Colour = [168, 78, 56];
const GREEN: Colour = [74, 128, 98];
/// The tomb city: half its width, and its back and front walls.
const WIDE: f32 = 80.;
const BACK: f32 = -120.;
const FRONT: f32 = 57.;
/// The front of the moon court.
const COURT: f32 = 108.;
/// The tower stands off the middle line, on purpose.
const TOWER: Vec2 = Vec2::new(-15., -91.);

pub(super) fn tomb(s: &mut Site) {
    let new = s.phase == Some("new");
    s.block(GRAVELLY, [0., 0., 184., 326.], 0., LOW);
    tower(s, new);
    walls(s, new);
    // The ditch that robbers dug down to the king runs up to the tower.
    if !new {
        let pit = [
            (9., LOW - 0.1),
            (9.4, LOW + 0.9),
            (5.6, LOW + 0.5),
            (0., LOW + 0.2),
        ];
        s.post(LOESS, TOWER + Vec2::new(3., 26.), &pit, s.steps(14, 9, 6));
    }
    offering_hall(s, new);
    for side in [-1., 1.] {
        gate_tower(s, Vec2::new(side * 34., 152.), new);
        stele_house(s, Vec2::new(side * 34., 126.), new);
    }
    if new {
        guards(s);
    }
}

fn tower(s: &mut Site, new: bool) {
    if !new {
        // Rammed earth, with the lines of its floors still in it.
        let mut line = vec![(17.5, 0.)];
        for i in 0..7 {
            let (r, y) = (16.6 - 1.85 * i as f32, LOW + 2.95 * i as f32);
            line.extend([(r, y + 0.4), (r - 0.7, y + 2.5), (r - 1.4, y + 2.9)]);
        }
        line.extend([(3., 21.4), (0., 21.9)]);
        s.stepped_mass(LOESS, TOWER, &line, s.steps(18, 12, 8));
        return;
    }
    let n = 8;
    let mut y = LOW;
    s.stepped_mass(BRICKY, TOWER, &[(19., 0.), (19., y + 1.2)], n);
    y += 1.2;
    for i in 0..7 {
        let r = 16.8 - 1.8 * i as f32;
        let h = 3.9 - 0.16 * i as f32;
        s.stepped_mass(RED_WALL, TOWER, &[(r, y), (r - 0.4, y + 0.72 * h)], n);
        let eave = [
            (r - 0.4, y + 0.66 * h),
            (r + 1.4, y + 0.7 * h),
            (r + 1.3, y + 0.78 * h),
            (r - 1.4, y + 1.04 * h),
        ];
        s.with_finish(Finish::RoofTile, |s| s.post(GREEN, TOWER, &eave, n));
        y += h;
    }
    let tip = [
        (4.2, y),
        (2., y + 1.6),
        (1.2, y + 1.8),
        (1.6, y + 3.),
        (0.5, y + 4.),
        (0., y + 6.),
    ];
    s.post(GREEN, TOWER, &tip, n);
}

const BRICKY: Colour = [160, 152, 138];

impl Site<'_> {
    /// A solid turned on `n` sides that fills its foot, with a box to each of its steps.
    fn stepped_mass(&mut self, c: Colour, p: Vec2, line: &[(f32, f32)], n: usize) {
        self.post(c, p, line, n);
        for w in line.windows(2) {
            let ([r, r2], [a, b]) = ([w[0].0, w[1].0], [w[0].1, w[1].1]);
            if b - a > 1. {
                let half = 0.86 * r.min(r2);
                self.m.collide(
                    point(p, 0.5 * (a + b)),
                    Vec3::new(2. * half, b - a, 2. * half),
                );
            }
        }
    }
}

/// The wall round the city, with a gate in each side and a tower at each corner.
fn walls(s: &mut Site, new: bool) {
    let middle = 0.5 * (BACK + FRONT);
    let long = FRONT - BACK;
    let court = 0.5 * (FRONT + COURT);
    // Where, how long, whether it runs along the way in, and how wide its gap is.
    let runs = [
        ([-WIDE, middle], long, true, 14.),
        ([WIDE, middle], long, true, 14.),
        ([0., BACK], 2. * WIDE, false, 14.),
        ([0., FRONT], 2. * WIDE, false, 14.),
        // The moon court, a smaller yard before the gate.
        ([-64., court], COURT - FRONT, true, 0.),
        ([64., court], COURT - FRONT, true, 0.),
        ([0., COURT], 128., false, 14.),
    ];
    for (k, &([x, z], l, along, gap)) in runs.iter().enumerate() {
        for side in [-1., 1.] {
            let part = 0.5 * (l - gap);
            let off = side * (0.5 * gap + 0.5 * part);
            let n = if new { 1 } else { s.steps(9, 9, 5) };
            for i in 0..n {
                let piece = part / n as f32;
                let u = off + piece * (i as f32 + 0.5) - 0.5 * part;
                let broken = spread(i * 7 + k * 13 + (side > 0.) as usize);
                let h = if new { 4.2 } else { 1.3 + 2.4 * broken };
                let at = if along {
                    [x, z + u, 2.6, piece]
                } else {
                    [x + u, z, piece, 2.6]
                };
                let c = if new { RED_WALL } else { LOESS };
                s.taper(c, at, 0., LOW + h, [at[2] - 0.5, at[3] - 0.1]);
                if new {
                    let cap = if along {
                        [x, z + u, 3.6, piece]
                    } else {
                        [x + u, z, piece, 3.6]
                    };
                    let small = if along { [0.4, piece] } else { [piece, 0.4] };
                    s.taper(GREEN, cap, LOW + 4.1, LOW + 5.2, small);
                }
            }
        }
        let p = Vec2::new(x, z);
        if gap == 0. {
            continue;
        }
        if new {
            // The gatehouse.
            s.placed(p, if along { 0.5 * PI } else { 0. }, |s| {
                for side in [-1., 1.] {
                    s.block(RED_WALL, [side * 5., 0., 4., 6.], 0., LOW + 5.4);
                }
                s.block(RED_WALL, [0., 0., 14., 6.], LOW + 4.2, LOW + 5.8);
                let half = Vec2::new(9., 5.4);
                s.swept_roof(GREEN, Vec2::ZERO, half, 5., [LOW + 5.8, 3.6]);
                s.ridge(GREEN, Vec2::ZERO, 5., LOW + 9.4, 0.5);
            });
        } else {
            for side in [-1., 1.] {
                let u = side * 7.;
                let q = if along {
                    p + Vec2::Y * u
                } else {
                    p + Vec2::X * u
                };
                heap_of_earth(s, q, 4.6, 3.6);
            }
        }
    }
    for (a, b) in [(-WIDE, BACK), (WIDE, BACK), (-WIDE, FRONT), (WIDE, FRONT)] {
        let p = Vec2::new(a, b);
        if new {
            s.stepped_mass(RED_WALL, p, &[(5., 0.), (4.4, LOW + 6.)], 12);
            let roof = [
                (6., LOW + 5.8),
                (4., LOW + 7.2),
                (1.2, LOW + 8.8),
                (0., LOW + 10.),
            ];
            s.post(GREEN, p, &roof, 12);
        } else {
            heap_of_earth(s, p, 5.4, 5.);
        }
    }
}

/// What the rain leaves of a tower.
fn heap_of_earth(s: &mut Site, p: Vec2, r: f32, h: f32) {
    let line = [
        (r, 0.),
        (0.8 * r, LOW + 0.5 * h),
        (0.5 * r, LOW + 0.9 * h),
        (0., LOW + h),
    ];
    s.stepped_mass(LOESS, p, &line, s.steps(11, 8, 6));
}

/// The hall where the dead king was brought his dinner.
fn offering_hall(s: &mut Site, new: bool) {
    let p = Vec2::new(-10., 34.);
    s.post(BRICKY, p, &[(11., 0.), (11., LOW + 0.9)], 8);
    if new {
        s.post(RED_WALL, p, &[(8., LOW + 0.9), (8., LOW + 5.4)], 8);
        let roof = [
            (11., LOW + 5.2),
            (8., LOW + 6.6),
            (4., LOW + 9.),
            (0.6, LOW + 11.6),
            (0., LOW + 12.8),
        ];
        s.with_finish(Finish::RoofTile, |s| s.post(GREEN, p, &roof, 8));
    } else {
        for i in 0..8 {
            let q = p + radial(i, 8) * 8.;
            s.block(GRANITE, [q.x, q.y, 1., 1.], LOW, LOW + 1.3);
        }
    }
}

/// One of the two towers that stand before everything else.
fn gate_tower(s: &mut Site, p: Vec2, new: bool) {
    if !new {
        let line = [
            (6., 0.),
            (5.4, LOW + 3.),
            (4.6, LOW + 6.),
            (3., LOW + 7.6),
            (0., LOW + 8.),
        ];
        s.stepped_mass(LOESS, p, &line, s.steps(12, 8, 6));
        return;
    }
    s.taper(RED_WALL, [p.x, p.y, 10., 10.], 0., LOW + 7.6, [8.4, 8.4]);
    s.block(RED, [p.x, p.y, 6., 6.], LOW + 7.6, LOW + 10.4);
    s.swept_roof(GREEN, p, Vec2::splat(5.2), 0.5, [LOW + 10.4, 3.8]);
}

fn stele_house(s: &mut Site, p: Vec2, new: bool) {
    s.taper(LOESS, [p.x, p.y, 17., 17.], 0., LOW + 1.7, [14., 14.]);
    let y = LOW + 1.7;
    if new {
        s.block(RED_WALL, [p.x, p.y, 10., 10.], y, y + 4.8);
        s.block(SHADE, [p.x, p.y + 5.02, 3., 0.12], y, y + 3.2);
        s.swept_roof(GREEN, p, Vec2::splat(7.4), 0.6, [y + 4.8, 4.4]);
    } else {
        // The stones that carried the steles: squat people on their knees.
        for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
            let q = p + Vec2::new(2.6 * a, 2.6 * b);
            s.block(GRANITE, [q.x, q.y, 1., 1.], y, y + 0.7);
            s.post(
                GRANITE,
                q,
                &[(0.36, y + 0.7), (0.4, y + 1.), (0., y + 1.3)],
                7,
            );
        }
    }
}

/// Stone officers in the court before the gate, in lines.
fn guards(s: &mut Site) {
    for i in 0..s.steps(24, 24, 12) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(
            side * (7. + 5. * ((i / 2) % 2) as f32),
            70. + 4.2 * (i / 4) as f32,
        );
        let line = [
            (0.5, LOW),
            (0.42, LOW + 1.3),
            (0.5, LOW + 1.8),
            (0.2, LOW + 2.),
            (0.26, LOW + 2.3),
            (0., LOW + 2.6),
        ];
        s.post(GRANITE, p, &line, s.steps(7, 5, 4));
    }
}
